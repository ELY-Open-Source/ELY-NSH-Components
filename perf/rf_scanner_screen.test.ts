import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0739 RfScannerScreen: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0739" } });
  await measure(app, "0739 RfScannerScreen mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0739 RFSCANNERSCREEN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
