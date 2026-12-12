import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1884 BioSection: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1884" } });
  await measure(app, "1884 BioSection theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
