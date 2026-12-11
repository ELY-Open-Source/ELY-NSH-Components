import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0044 TriStateCheckbox: checks all and clears", async () => {
  const app = await open("../App.tsx", { storage: { page: "0044" } });
  await app.press("0044 TRISTATECHECKBOX");
  await measure(app, "0044 TriStateCheckbox all", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:ALL INPUT CHANNELS >> nth=0");
      await app.press("label:ALL INPUT CHANNELS >> nth=0");
      await app.press("label:CH 02 MIC >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
