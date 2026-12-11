import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0239 VolumeControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0239" } });
  await measure(app, "0239 VolumeControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0239 VOLUMECONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
