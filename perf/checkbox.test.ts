import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0041 Checkbox: checks and clears", async () => {
  const app = await open("../App.tsx", { storage: { page: "0041" } });
  await app.press("0041 CHECKBOX");
  await measure(app, "0041 Checkbox flip", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:ARM MAIN OUTPUT >> nth=0");
      await app.press("label:ARM MAIN OUTPUT >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
