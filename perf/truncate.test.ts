import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0068 Truncate: opens and closes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0068" } });
  await app.press("0068 TRUNCATE");
  await measure(app, "0068 Truncate toggle", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:MORE >> nth=0");
      await app.wait(200);
      await app.press("label:LESS >> nth=0");
      await app.wait(200);
    }
  });
}, 60_000);
