import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1679 MirrorAdjust: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1679" } });
  await measure(app, "1679 MirrorAdjust mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1679 MIRRORADJUST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
