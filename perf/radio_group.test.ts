import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0031 RadioGroup: moves the check", async () => {
  const app = await open("../App.tsx", { storage: { page: "0031" } });
  await app.press("0031 RADIOGROUP");
  await measure(app, "0031 RadioGroup check", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:48 DB/OCT >> nth=0");
      await app.press("label:12 DB/OCT >> nth=0");
      await app.press("label:PRECISION >> nth=0");
      await app.press("label:LOW LATENCY >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
