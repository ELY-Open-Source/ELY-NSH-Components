import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0204 MonthPicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0204" } });
  await measure(app, "0204 MonthPicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0204 MONTHPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
