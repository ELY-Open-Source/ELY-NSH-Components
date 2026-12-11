import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1270 AiChatSidebar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1270" } });
  await measure(app, "1270 AiChatSidebar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1270 AICHATSIDEBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
