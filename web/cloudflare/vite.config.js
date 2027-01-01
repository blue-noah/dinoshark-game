// Quello che lancia `cf build`: copia il gioco già costruito, così com'è, accanto al suo Worker (ADR 0025).
import { cloudflare } from "@cloudflare/vite-plugin";
import { defineConfig } from "vite";

export default defineConfig({ publicDir: "../../site", plugins: [cloudflare()] });
