import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1464 FrameComment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1464" } });
  await measure(app, "1464 FrameComment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1464 FRAMECOMMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
