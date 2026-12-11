import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0338 SwingControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0338" } });
  await measure(app, "0338 SwingControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0338 SWINGCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
