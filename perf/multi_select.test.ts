import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0030 MultiSelect: adds chips and clears", async () => {
  const app = await open("../App.tsx", { storage: { page: "0030" } });
  await app.press("0030 MULTISELECT");
  await measure(app, "0030 MultiSelect chips", async () => {
    for (let i = 0; i < 4; i++) {
      await app.type("label:ROUTED CHANNELS >> nth=0", "CH");
      await app.press("label:CH 03 SYNTH");
      await app.press("label:CH 05 VOX");
      await app.keyboard.press("escape");
      await app.press("label:CLEAR ALL CHANNELS >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
