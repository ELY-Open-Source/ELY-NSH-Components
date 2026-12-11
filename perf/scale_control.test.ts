import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1242 ScaleControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1242" } });
  await measure(app, "1242 ScaleControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1242 SCALECONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
