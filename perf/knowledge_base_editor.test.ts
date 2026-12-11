import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1149 KnowledgeBaseEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1149" } });
  await measure(app, "1149 KnowledgeBaseEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1149 KNOWLEDGEBASEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
