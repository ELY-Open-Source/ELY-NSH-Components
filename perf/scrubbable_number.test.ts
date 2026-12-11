import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0058 ScrubbableNumber: scrubs sideways", async () => {
  const app = await open("../App.tsx", { storage: { page: "0058" } });
  await app.press("0058 SCRUBBABLENUMBER");
  await measure(app, "0058 ScrubbableNumber scrub", async () => {
    for (let i = 0; i < 4; i++) {
      await app.drag("label:FINE TUNE >> nth=0", { x: 96 });
      await app.drag("label:FINE TUNE >> nth=0", { x: -96 });
    }
  });
}, 60_000);
