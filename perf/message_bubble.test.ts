import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0270 MessageBubble: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0270" } });
  await measure(app, "0270 MessageBubble mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0270 MESSAGEBUBBLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
