import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0601 QaSection: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0601" } });
  await measure(app, "0601 QaSection theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
