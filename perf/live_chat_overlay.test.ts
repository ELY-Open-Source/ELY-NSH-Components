import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1488 LiveChatOverlay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1488" } });
  await measure(app, "1488 LiveChatOverlay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1488 LIVECHATOVERLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
