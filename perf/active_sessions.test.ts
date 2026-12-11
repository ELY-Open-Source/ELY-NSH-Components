import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1956 ActiveSessions: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1956" } });
  await measure(app, "1956 ActiveSessions mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1956 ACTIVESESSIONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
