import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0043 Switch: slides the thumb", async () => {
  const app = await open("../App.tsx", { storage: { page: "0043" } });
  await app.press("0043 SWITCH");
  await measure(app, "0043 Switch slide", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:PHANTOM POWER >> nth=0");
      await app.press("label:PHANTOM POWER >> nth=1");
      await app.wait(100);
    }
  });
}, 60_000);
