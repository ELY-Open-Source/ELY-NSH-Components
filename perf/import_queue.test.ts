import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1429 ImportQueue: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1429" } });
  await measure(app, "1429 ImportQueue theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
