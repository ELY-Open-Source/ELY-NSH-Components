import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0392 PositionCloseDialog: opens, sets the share and cancels", async () => {
  const app = await open("../App.tsx", { storage: { page: "0392" } });
  await app.press("0392 POSITIONCLOSEDIALOG");
  await measure(app, "0392 PositionCloseDialog open and drag", async () => {
    for (let i = 0; i < 3; i++) {
      await app.press("CLOSE POSITION");
      await app.waitFor("CONFIRM CLOSE");
      await app.drag("label:CLOSE SIZE", { y: 68 });
      await app.press("CANCEL");
      await app.wait(300);
    }
  });
}, 60_000);
