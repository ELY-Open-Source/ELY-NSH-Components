import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0009 HoldButton: holds to the end and lets go early", async () => {
  const app = await open("../App.tsx", { storage: { page: "0009" } });
  await app.press("0009 HOLDBUTTON");
  await measure(app, "0009 HoldButton hold", async () => {
    for (let i = 0; i < 3; i++) {
      await app.dragAndHold("label:[HOLD TO CONFIRM] >> nth=0", { x: 0, y: 0 });
      await app.wait(1400);
      await app.drop();
      await app.dragAndHold("label:[HOLD TO ERASE]", { x: 0, y: 0 });
      await app.wait(500);
      await app.drop();
      await app.wait(300);
    }
  });
}, 60_000);
