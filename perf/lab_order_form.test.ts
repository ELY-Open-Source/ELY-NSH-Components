import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0874 LabOrderForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0874" } });
  await measure(app, "0874 LabOrderForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0874 LABORDERFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
