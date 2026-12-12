import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1268 CommandHistory: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1268" } });
  await measure(app, "1268 CommandHistory theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
