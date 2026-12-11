import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2546 AgentRunTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2546" } });
  await measure(app, "2546 AgentRunTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2546 AGENTRUNTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
