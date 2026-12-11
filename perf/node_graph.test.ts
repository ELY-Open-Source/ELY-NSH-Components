import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1413 NodeGraph: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1413" } });
  await measure(app, "1413 NodeGraph mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1413 NODEGRAPH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
