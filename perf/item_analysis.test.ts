import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1042 ItemAnalysis: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1042" } });
  await measure(app, "1042 ItemAnalysis theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
