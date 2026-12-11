import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0048 PowerToggle: powers on and off", async () => {
  const app = await open("../App.tsx", { storage: { page: "0048" } });
  await app.press("0048 POWERTOGGLE");
  await measure(app, "0048 PowerToggle power", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:UNIT POWER >> nth=0");
      await app.press("label:UNIT POWER >> nth=1");
      await app.wait(100);
    }
  });
}, 60_000);
