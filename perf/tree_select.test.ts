import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0037 TreeSelect: folds a bus open and chooses a leg", async () => {
  const app = await open("../App.tsx", { storage: { page: "0037" } });
  await app.press("0037 TREESELECT");
  await measure(app, "0037 TreeSelect fold and choose", async () => {
    await app.press("label:SIGNAL BUS >> nth=0");
    await app.press("label:MONITOR BUS");
    await app.press("role:tree >> text:MONITOR BUS R");
    for (let i = 0; i < 4; i++) {
      await app.press("label:SIGNAL BUS >> nth=0");
      await app.press("role:tree >> text:MONITOR BUS L");
      await app.press("label:SIGNAL BUS >> nth=0");
      await app.press("role:tree >> text:MONITOR BUS R");
      await app.wait(100);
    }
  });
}, 60_000);
