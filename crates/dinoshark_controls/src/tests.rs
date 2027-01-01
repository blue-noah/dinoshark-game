use std::string::String;
use std::vec::Vec;
use std::{assert_eq, assert_ne, vec};

use super::*;

/// Gli ambiti che ascoltano insieme a `scope`.
fn together(scope: Scope) -> Vec<Scope> {
    match scope {
        Scope::Game | Scope::Title => vec![scope, Scope::Everywhere],
        Scope::Everywhere => vec![scope, Scope::Game, Scope::Title],
        alone => vec![alone],
    }
}

fn keys(platform: Platform, action: Action) -> Vec<Key> {
    ways(platform, action).concat()
}

/// I tasti di un'azione in parole.
fn words(platform: Platform, action: Action) -> String {
    let ways = ways(platform, action).iter();
    let ways: Vec<String> = ways
        .map(|way| {
            way.iter()
                .map(|key| key.label())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    ways.join(", ")
}

#[test]
fn given_every_action_when_reading_the_tables_then_each_is_in_its_place_and_has_its_name() {
    for (index, action) in Action::ALL.into_iter().enumerate() {
        assert_eq!(action as usize, index);
        assert_eq!(BASE[index].0, action, "BASE è nell'ordine delle azioni");
        for other in &Action::ALL[..index] {
            assert_ne!(action.name(), other.name());
        }
    }
    assert_eq!(
        Platform::ALL.map(Platform::name),
        ["desktop", "web", "amiga", "msx"]
    );
}

#[test]
fn given_a_key_when_two_actions_listen_together_then_it_is_only_of_one() {
    for platform in Platform::ALL {
        for action in Action::ALL {
            for other in Action::ALL {
                if action == other || !together(action.scope()).contains(&other.scope()) {
                    continue;
                }
                for key in keys(platform, action) {
                    assert!(
                        !keys(platform, other).contains(&key),
                        "{platform:?}: {key:?} è di {action:?} e di {other:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn given_every_platform_when_an_action_is_there_then_its_keyboard_has_the_keys() {
    for platform in Platform::ALL {
        for action in Action::ALL {
            let keys = keys(platform, action);
            assert_eq!(keys.is_empty(), absent(platform, action).is_some());
            for key in keys {
                match platform {
                    Platform::Amiga => assert!(key.amiga().is_some(), "{action:?} {key:?}"),
                    Platform::Msx => assert!(key.msx().is_some(), "{action:?} {key:?}"),
                    Platform::Desktop | Platform::Web => {}
                }
            }
        }
    }
}

#[test]
fn given_an_exception_when_reading_it_then_the_platform_has_that_action() {
    for (platform, action, own) in OVERRIDES {
        assert_eq!(absent(*platform, *action), None);
        assert_ne!(
            *own, BASE[*action as usize].1,
            "{platform:?} {action:?}: è già così"
        );
    }
    for (platform, actions, why) in ABSENT {
        assert!(!why.is_empty(), "{platform:?} {actions:?}");
    }
}

#[test]
fn given_the_platforms_when_playing_then_the_keys_are_these() {
    for platform in Platform::ALL {
        assert_eq!(words(platform, Action::Walk), "← →, A D");
        assert_eq!(words(platform, Action::Jump), "Space, ↑, W, Enter");
        assert_eq!(
            words(platform, Action::Start),
            words(platform, Action::Jump)
        );
        assert_eq!(words(platform, Action::ToTitle), "Esc");
    }
    let sound = Platform::ALL.map(|platform| words(platform, Action::Sound));
    assert_eq!(sound, ["V", "V", "M, V", "M, V"]);
    let quit = Platform::ALL.map(|platform| words(platform, Action::Quit));
    assert_eq!(quit, ["Q", "", "Q", ""]);
    let settings = Platform::ALL.map(|platform| words(platform, Action::OpenSettings));
    assert_eq!(settings, ["", "", "S", ""]);
}
