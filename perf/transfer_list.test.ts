import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0038 TransferList: moves rows across and back", async () => {
  const app = await open("../App.tsx", { storage: { page: "0038" } });
  await app.press("0038 TRANSFERLIST");
  await measure(app, "0038 TransferList move", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:IN 03 LINE >> nth=0");
      await app.press("label:ASSIGN SELECTED >> nth=0");
      await app.press("label:ASSIGN ALL >> nth=0");
      await app.press("label:REMOVE ALL >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
