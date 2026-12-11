import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1303 StereoWidthControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1303" } });
  await measure(app, "1303 StereoWidthControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1303 STEREOWIDTHCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
