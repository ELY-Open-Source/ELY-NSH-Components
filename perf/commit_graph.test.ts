import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1164 CommitGraph: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1164" } });
  await measure(app, "1164 CommitGraph mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1164 COMMITGRAPH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
