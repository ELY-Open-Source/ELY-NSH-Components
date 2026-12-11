import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0014 TextArea: types lines and grows", async () => {
  const app = await open("../App.tsx", { storage: { page: "0014" } });
  await app.press("0014 TEXTAREA");
  await measure(app, "0014 TextArea type", async () => {
    for (let i = 0; i < 3; i++) {
      await app.type("label:PATCH NOTES >> nth=0", "DAC 2 RECALIBRATED\nBUS 3 OK\n");
      await app.type("label:SESSION LOG", "CH1 PEAK\nCH2 CLIP\nCH3 OK\n");
      await app.clear("label:PATCH NOTES >> nth=0");
      await app.clear("label:SESSION LOG");
    }
  });
}, 60_000);
