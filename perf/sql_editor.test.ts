import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1224 SqlEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1224" } });
  await measure(app, "1224 SqlEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1224 SQLEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
