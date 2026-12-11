import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0586 AtmFinder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0586" } });
  await measure(app, "0586 AtmFinder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0586 ATMFINDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
