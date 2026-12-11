import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0040 IconPicker: filters and chooses", async () => {
  const app = await open("../App.tsx", { storage: { page: "0040" } });
  await app.press("0040 ICONPICKER");
  await measure(app, "0040 IconPicker filter and choose", async () => {
    for (let i = 0; i < 4; i++) {
      await app.type("label:Filter icons... >> nth=0", "EYE");
      await app.press("label:EYE OFF >> nth=0");
      await app.type("label:Filter icons... >> nth=0", "");
      await app.press("label:PLAY >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
