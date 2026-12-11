import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2569 KnowledgeBaseList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2569" } });
  await measure(app, "2569 KnowledgeBaseList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2569 KNOWLEDGEBASELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
