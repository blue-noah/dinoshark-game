use std::io::{self, BufRead, Cursor, Read, Write};

use serde_json::{Value, json};

use super::*;

fn send(session: &mut Session, request: &Value) -> Value {
    serde_json::from_str(&session.handle(&request.to_string())).unwrap()
}

fn events(response: &Value) -> Vec<(u64, String)> {
    response["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|event| {
            (
                event["tick"].as_u64().unwrap(),
                event["event"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn names(response: &Value) -> Vec<String> {
    events(response).into_iter().map(|(_, name)| name).collect()
}

#[test]
fn given_a_new_session_when_observing_then_the_day_has_not_started_on_the_prototype_level() {
    let mut session = Session::default();

    let response = send(&mut session, &json!({"cmd": "observe"}));

    assert_eq!(response["protocol"], PROTOCOL_VERSION);
    assert_eq!(response["tick"], 0);
    assert_eq!(response["day_over"], false);
    assert_eq!(response["dinoshark"]["x"], 1.5);
    assert_eq!(response["dinoshark"]["y"], 2.0);
    assert_eq!(response["dinoshark"]["grounded"], false);
    assert_eq!(response["events"], json!([]));
    assert!(response["view"].as_str().unwrap().contains('D'));
}

#[test]
fn given_a_session_when_stepping_right_for_many_ticks_then_the_dinoshark_runs_and_events_carry_their_tick()
 {
    let mut session = Session::default();

    let response = send(
        &mut session,
        &json!({"cmd": "step", "horizontal": "right", "ticks": 30}),
    );

    assert_eq!(response["tick"], 30);
    assert_eq!(events(&response), vec![(1, "landed".to_owned())]);
    assert!(response["dinoshark"]["x"].as_f64().unwrap() > 2.5);
    assert!(response["dinoshark"]["vx"].as_f64().unwrap() > 0.0);
    assert_eq!(response["dinoshark"]["grounded"], true);
}

#[test]
fn given_a_session_when_stepping_left_then_the_dinoshark_moves_left() {
    let mut session = Session::default();
    send(
        &mut session,
        &json!({"cmd": "reset", "level": "...S\n####"}),
    );

    let response = send(
        &mut session,
        &json!({"cmd": "step", "horizontal": "left", "ticks": 10}),
    );

    assert!(response["dinoshark"]["x"].as_f64().unwrap() < 3.5);
    assert!(response["dinoshark"]["vx"].as_f64().unwrap() < 0.0);
}

#[test]
fn given_a_step_without_options_when_it_runs_then_it_stands_still_for_one_tick() {
    let mut session = Session::default();

    let response = send(&mut session, &json!({"cmd": "step"}));

    assert_eq!(response["tick"], 1);
    assert_eq!(response["dinoshark"]["vx"], 0.0);
}

#[test]
fn given_a_dinoshark_on_the_ground_when_stepping_with_jump_then_the_jump_is_reported() {
    let mut session = Session::default();
    send(&mut session, &json!({"cmd": "step"}));

    let response = send(
        &mut session,
        &json!({"cmd": "step", "jump": true, "ticks": 5}),
    );

    assert_eq!(events(&response), vec![(2, "jumped".to_owned())]);
    assert!(response["dinoshark"]["vy"].as_f64().unwrap() > 0.0);
}

#[test]
fn given_zero_ticks_when_stepping_then_an_error_is_returned() {
    let mut session = Session::default();

    let response = send(&mut session, &json!({"cmd": "step", "ticks": 0}));

    assert_eq!(
        response,
        json!({"protocol": PROTOCOL_VERSION, "error": "ticks deve essere tra 1 e 3600, ricevuto 0"})
    );
}

#[test]
fn given_too_many_ticks_when_stepping_then_an_error_is_returned_and_the_day_does_not_advance() {
    let mut session = Session::default();

    let limit = send(
        &mut session,
        &json!({"cmd": "step", "ticks": MAX_TICKS_PER_STEP}),
    );
    let response = send(
        &mut session,
        &json!({"cmd": "step", "ticks": MAX_TICKS_PER_STEP + 1}),
    );

    assert_eq!(limit["tick"], MAX_TICKS_PER_STEP);
    assert_eq!(
        response["error"],
        "ticks deve essere tra 1 e 3600, ricevuto 3601"
    );
    let observed = send(&mut session, &json!({"cmd": "observe"}));
    assert_eq!(observed["tick"], MAX_TICKS_PER_STEP);
}

#[test]
fn given_text_that_is_not_json_when_handling_it_then_an_invalid_request_error_is_returned() {
    let mut session = Session::default();

    let response: Value = serde_json::from_str(&session.handle("salta!")).unwrap();

    assert_eq!(response["protocol"], PROTOCOL_VERSION);
    assert!(
        response["error"]
            .as_str()
            .unwrap()
            .starts_with("richiesta non valida: ")
    );
}

#[test]
fn given_an_unknown_command_when_handling_it_then_an_invalid_request_error_is_returned() {
    let mut session = Session::default();

    let response = send(&mut session, &json!({"cmd": "fly"}));

    assert!(
        response["error"]
            .as_str()
            .unwrap()
            .starts_with("richiesta non valida: ")
    );
}

#[test]
fn given_a_drawn_level_when_resetting_then_the_day_starts_again_on_that_level() {
    let mut session = Session::default();
    send(&mut session, &json!({"cmd": "step", "ticks": 10}));

    let response = send(&mut session, &json!({"cmd": "reset", "level": "S.B\n###"}));

    assert_eq!(response["tick"], 0);
    assert_eq!(response["view"], "D.B\n###");
}

#[test]
fn given_no_level_when_resetting_then_the_day_starts_again_on_the_prototype_level() {
    let mut session = Session::default();
    send(&mut session, &json!({"cmd": "reset", "level": "S.B\n###"}));

    let response = send(&mut session, &json!({"cmd": "reset"}));

    let first_row = response["view"].as_str().unwrap().lines().next().unwrap();
    assert_eq!(first_row.len(), usize::try_from(VIEW_COLUMNS).unwrap());
}

#[test]
fn given_an_invalid_level_when_resetting_then_an_error_is_returned_and_the_day_continues() {
    let mut session = Session::default();
    send(&mut session, &json!({"cmd": "step", "ticks": 10}));

    let response = send(&mut session, &json!({"cmd": "reset", "level": "...\n###"}));

    assert_eq!(
        response,
        json!({"protocol": PROTOCOL_VERSION, "error": "livello non valido: il livello non ha una partenza 'S'"})
    );
    assert_eq!(send(&mut session, &json!({"cmd": "observe"}))["tick"], 10);
}

#[test]
fn given_a_bed_ahead_when_stepping_for_many_ticks_then_stepping_stops_when_the_day_is_over() {
    let mut session = Session::default();
    send(&mut session, &json!({"cmd": "reset", "level": "S.B\n###"}));

    let response = send(
        &mut session,
        &json!({"cmd": "step", "horizontal": "right", "ticks": 600}),
    );

    assert_eq!(response["day_over"], true);
    assert!(response["tick"].as_u64().unwrap() < 600);
    assert_eq!(names(&response), vec!["landed", "reached_bed"]);
}

#[test]
fn given_a_pit_ahead_when_stepping_into_it_then_the_fall_is_reported() {
    let mut session = Session::default();
    send(
        &mut session,
        &json!({"cmd": "reset", "level": "S.....\n##...."}),
    );

    let response = send(
        &mut session,
        &json!({"cmd": "step", "horizontal": "right", "ticks": 300}),
    );

    assert!(names(&response).contains(&"fell_in_pit".to_owned()));
}

#[test]
fn given_lines_of_requests_when_running_then_each_non_blank_line_gets_one_response_line() {
    let input = Cursor::new("{\"cmd\":\"observe\"}\n\n   \n{\"cmd\":\"step\",\"ticks\":2}\n");
    let mut output = Vec::new();

    run(input, &mut output).unwrap();

    let lines: Vec<Value> = String::from_utf8(output)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["tick"], 0);
    assert_eq!(lines[1]["tick"], 2);
}

struct BrokenInput;

impl Read for BrokenInput {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("stdin chiuso"))
    }
}

impl BufRead for BrokenInput {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        Err(io::Error::other("stdin chiuso"))
    }

    fn consume(&mut self, _: usize) {}
}

struct BrokenOutput {
    fail_on_flush: bool,
}

impl Write for BrokenOutput {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if self.fail_on_flush {
            Ok(buffer.len())
        } else {
            Err(io::Error::other("stdout chiuso"))
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("stdout chiuso"))
    }
}

#[test]
fn given_an_input_that_fails_when_running_then_the_error_is_returned() {
    let error = run(BrokenInput, Vec::new()).unwrap_err();

    assert_eq!(error.to_string(), "stdin chiuso");
}

#[test]
fn given_an_output_that_fails_when_running_then_the_error_is_returned() {
    let input = || Cursor::new("{\"cmd\":\"observe\"}\n");

    let on_write = run(
        input(),
        BrokenOutput {
            fail_on_flush: false,
        },
    )
    .unwrap_err();
    let on_flush = run(
        input(),
        BrokenOutput {
            fail_on_flush: true,
        },
    )
    .unwrap_err();

    assert_eq!(on_write.to_string(), "stdout chiuso");
    assert_eq!(on_flush.to_string(), "stdout chiuso");
}

#[test]
fn given_a_food_ahead_when_the_dinoshark_eats_it_then_the_event_names_the_food_and_the_meal_lists_it()
 {
    let mut session = Session::default();
    send(
        &mut session,
        &json!({"cmd": "reset", "level": "S..f.\n#####"}),
    );

    let response = send(
        &mut session,
        &json!({"cmd": "step", "horizontal": "right", "ticks": 60}),
    );

    let ate: Vec<&Value> = response["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event"] == "ate")
        .collect();
    assert_eq!(ate.len(), 1);
    assert_eq!(ate[0]["food"], "strawberry");
    assert_eq!(response["meal"], json!(["strawberry"]));
}

#[test]
fn given_an_event_that_is_not_a_meal_when_reporting_it_then_it_has_no_food() {
    let mut session = Session::default();

    let response = send(&mut session, &json!({"cmd": "step"}));

    assert_eq!(response["events"][0]["event"], "landed");
    assert!(response["events"][0].get("food").is_none());
    assert_eq!(response["meal"], json!([]));
}

#[test]
fn given_a_demonic_critter_below_when_the_dinoshark_lands_on_it_then_the_events_name_it_and_the_view_loses_it()
 {
    let mut session = Session::default();
    send(
        &mut session,
        &json!({"cmd": "reset", "level": "S\n.\n.\nG\n#"}),
    );

    let response = send(&mut session, &json!({"cmd": "step", "ticks": 40}));

    let purified: Vec<&Value> = response["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event"] == "purified")
        .collect();
    assert_eq!(purified.len(), 1);
    assert_eq!(purified[0]["critter"], "crab");
    assert!(names(&response).contains(&"bounced".to_owned()));
    assert!(!response["view"].as_str().unwrap().contains('G'));
}

#[test]
fn given_a_platform_above_when_the_dinoshark_bumps_it_then_the_event_names_the_tile() {
    let mut session = Session::default();
    send(
        &mut session,
        &json!({"cmd": "reset", "level": "...\n.#.\n...\n.S.\n###"}),
    );

    let response = send(
        &mut session,
        &json!({"cmd": "step", "jump": true, "ticks": 30}),
    );

    let bumped: Vec<&Value> = response["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event"] == "bumped")
        .collect();
    assert_eq!(bumped.len(), 1);
    assert_eq!(bumped[0]["tile"], json!([1, 3]));
}

#[test]
fn given_a_demonic_critter_ahead_when_the_dinoshark_walks_into_it_then_the_push_is_reported() {
    let mut session = Session::default();
    send(
        &mut session,
        &json!({"cmd": "reset", "level": "S..L...\n#######"}),
    );

    let response = send(
        &mut session,
        &json!({"cmd": "step", "horizontal": "right", "ticks": 40}),
    );

    assert!(names(&response).contains(&"pushed".to_owned()));
}
