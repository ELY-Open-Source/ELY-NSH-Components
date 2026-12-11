import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0015 PasswordField: fills the strength bar and reveals", async () => {
  const app = await open("../App.tsx", { storage: { page: "0015" } });
  await app.press("0015 PASSWORDFIELD");
  await measure(app, "0015 PasswordField strength", async () => {
    for (let i = 0; i < 4; i++) {
      await app.type("label:NEW PASSWORD >> nth=0", "Bench-04x");
      await app.press("label:TOGGLE PASSWORD >> nth=1");
      await app.wait(200);
      await app.press("label:TOGGLE PASSWORD >> nth=1");
      await app.clear("label:NEW PASSWORD >> nth=0");
    }
  });
}, 60_000);
