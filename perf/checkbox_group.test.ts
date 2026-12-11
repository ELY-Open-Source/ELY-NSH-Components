import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0042 CheckboxGroup: checks rows and cards", async () => {
  const app = await open("../App.tsx", { storage: { page: "0042" } });
  await app.press("0042 CHECKBOXGROUP");
  await measure(app, "0042 CheckboxGroup check", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:RAIL CURRENT >> nth=0");
      await app.press("label:RAIL CURRENT >> nth=0");
      await app.press("label:SOFT LIMITER >> nth=0");
      await app.press("label:SOFT LIMITER >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
