import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2564 HandoffToHuman: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2564" } });
  await measure(app, "2564 HandoffToHuman theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
