import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1452 ZebraOverlay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1452" } });
  await measure(app, "1452 ZebraOverlay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1452 ZEBRAOVERLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
