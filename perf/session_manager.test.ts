import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1096 SessionManager: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1096" } });
  await measure(app, "1096 SessionManager mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1096 SESSIONMANAGER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
