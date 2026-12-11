import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0047 RockerSwitch: rocks between faces", async () => {
  const app = await open("../App.tsx", { storage: { page: "0047" } });
  await app.press("0047 ROCKERSWITCH");
  await measure(app, "0047 RockerSwitch rock", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:MAINS RELAY >> nth=0");
      await app.press("label:MAINS RELAY >> nth=1");
      await app.wait(100);
    }
  });
}, 60_000);
