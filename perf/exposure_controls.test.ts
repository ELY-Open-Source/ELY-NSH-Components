import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1446 ExposureControls: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1446" } });
  await measure(app, "1446 ExposureControls mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1446 EXPOSURECONTROLS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
