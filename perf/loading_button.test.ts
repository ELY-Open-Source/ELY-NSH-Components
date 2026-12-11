import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0010 LoadingButton: pulses its dots and stops", async () => {
  const app = await open("../App.tsx", { storage: { page: "0010" } });
  await app.press("0010 LOADINGBUTTON");
  await measure(app, "0010 LoadingButton pulse", async () => {
    for (let i = 0; i < 3; i++) {
      await app.wait(1200);
      await app.press("TOGGLE LOADING");
      await app.press("SUBMIT >> nth=0");
      await app.press("TOGGLE LOADING");
    }
  });
}, 60_000);
