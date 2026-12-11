import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1688 SentryMode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1688" } });
  await measure(app, "1688 SentryMode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1688 SENTRYMODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
