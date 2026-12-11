import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2030 CopyrightCheck: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2030" } });
  await measure(app, "2030 CopyrightCheck mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2030 COPYRIGHTCHECK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
