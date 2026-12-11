import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1578 TriggerPicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1578" } });
  await measure(app, "1578 TriggerPicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1578 TRIGGERPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
