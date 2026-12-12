import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2572 RetrievalDebugger: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2572" } });
  await measure(app, "2572 RetrievalDebugger theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
