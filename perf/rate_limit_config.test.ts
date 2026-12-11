import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2625 RateLimitConfig: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2625" } });
  await measure(app, "2625 RateLimitConfig mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2625 RATELIMITCONFIG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
