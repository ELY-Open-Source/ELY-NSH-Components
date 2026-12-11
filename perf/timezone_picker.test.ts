import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0209 TimezonePicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0209" } });
  await measure(app, "0209 TimezonePicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0209 TIMEZONEPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
