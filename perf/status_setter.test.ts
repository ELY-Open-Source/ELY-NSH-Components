import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1892 StatusSetter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1892" } });
  await measure(app, "1892 StatusSetter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1892 STATUSSETTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
