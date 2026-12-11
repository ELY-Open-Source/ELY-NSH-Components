import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0022 MaskedInput: fills the pattern", async () => {
  const app = await open("../App.tsx", { storage: { page: "0022" } });
  await app.press("0022 MASKEDINPUT");
  await measure(app, "0022 MaskedInput fill", async () => {
    for (let i = 0; i < 4; i++) {
      await app.type("label:CALIBRATION DATE >> nth=0", "20261209");
      await app.waitFor("COMPLETE: 2026-12-09");
      await app.clear("label:CALIBRATION DATE >> nth=0");
    }
  });
}, 60_000);
