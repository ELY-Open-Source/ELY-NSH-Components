import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2174 QuestFlowEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2174" } });
  await measure(app, "2174 QuestFlowEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2174 QUESTFLOWEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
