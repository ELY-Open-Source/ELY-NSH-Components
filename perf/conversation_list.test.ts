import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0272 ConversationList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0272" } });
  await measure(app, "0272 ConversationList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0272 CONVERSATIONLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
