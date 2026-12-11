import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2609 HumanInLoopNode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2609" } });
  await measure(app, "2609 HumanInLoopNode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2609 HUMANINLOOPNODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
