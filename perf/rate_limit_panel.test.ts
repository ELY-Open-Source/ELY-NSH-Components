import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1223 RateLimitPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1223" } });
  await measure(app, "1223 RateLimitPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1223 RATELIMITPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
