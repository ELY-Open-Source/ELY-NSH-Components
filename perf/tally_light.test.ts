import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1499 TallyLight: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1499" } });
  await measure(app, "1499 TallyLight theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
