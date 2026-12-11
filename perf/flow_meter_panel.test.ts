import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2401 FlowMeterPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2401" } });
  await measure(app, "2401 FlowMeterPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2401 FLOWMETERPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
