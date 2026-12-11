import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0051 Slider: drags the level thumb", async () => {
  const app = await open("../App.tsx", { storage: { page: "0051" } });
  await app.press("0051 SLIDER");
  await measure(app, "0051 Slider drag", async () => {
    for (let i = 0; i < 4; i++) {
      await app.drag("label:OUTPUT LEVEL >> nth=0", { x: -120 });
      await app.drag("label:OUTPUT LEVEL >> nth=0", { x: 120 });
    }
  });
}, 60_000);
