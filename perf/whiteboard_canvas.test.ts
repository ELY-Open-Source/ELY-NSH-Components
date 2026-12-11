import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0265 WhiteboardCanvas: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0265" } });
  await measure(app, "0265 WhiteboardCanvas mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0265 WHITEBOARDCANVAS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
