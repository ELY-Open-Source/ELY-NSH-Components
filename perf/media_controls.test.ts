import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0243 MediaControls: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0243" } });
  await measure(app, "0243 MediaControls mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0243 MEDIACONTROLS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
