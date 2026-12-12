import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1000 ResourceLibrary: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1000" } });
  await measure(app, "1000 ResourceLibrary theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
