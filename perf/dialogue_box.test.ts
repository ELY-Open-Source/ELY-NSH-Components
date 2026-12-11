import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2089 DialogueBox: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2089" } });
  await measure(app, "2089 DialogueBox mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2089 DIALOGUEBOX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
