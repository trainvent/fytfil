import { defineConfig } from "@playwright/test";

const baseURL = "http://127.0.0.1:3211";
export default defineConfig({
  testDir: "./tests",
  outputDir: "build/test-results",
  use: {
    baseURL,
    channel: "chrome",
    launchOptions: { args: ["--enable-unsafe-swiftshader"] },
  },
  webServer: {
    command: "npm run build && sirv out --host 127.0.0.1 --port 3211",
    url: baseURL,
    timeout: 900000,
  },
});
