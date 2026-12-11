import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0202 TimePicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0202" } });
  await measure(app, "0202 TimePicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0202 TIMEPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
