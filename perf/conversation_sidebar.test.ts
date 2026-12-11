import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2536 ConversationSidebar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2536" } });
  await measure(app, "2536 ConversationSidebar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2536 CONVERSATIONSIDEBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
