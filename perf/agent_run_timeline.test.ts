import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2546 AgentRunTimeline: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2546" } });
  await measure(app, "2546 AgentRunTimeline theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
