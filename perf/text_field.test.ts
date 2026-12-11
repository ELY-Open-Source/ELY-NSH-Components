import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0013 TextField: types, submits and turns invalid", async () => {
  const app = await open("../App.tsx", { storage: { page: "0013" } });
  await app.press("0013 TEXTFIELD");
  await measure(app, "0013 TextField type", async () => {
    for (let i = 0; i < 4; i++) {
      await app.type("label:DEVICE NAME >> nth=0", "BENCH-04\n");
      await app.clear("label:DEVICE NAME >> nth=0");
      await app.type("label:EMAIL ADDRESS", "ops@");
      await app.wait(300);
      await app.type("label:EMAIL ADDRESS", "ely.dev");
      await app.clear("label:EMAIL ADDRESS");
    }
  });
}, 60_000);
