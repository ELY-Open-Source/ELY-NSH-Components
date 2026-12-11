import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0495 PayeePicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0495" } });
  await measure(app, "0495 PayeePicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0495 PAYEEPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
