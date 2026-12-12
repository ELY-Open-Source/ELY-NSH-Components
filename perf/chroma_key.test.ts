import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1416 ChromaKey: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1416" } });
  await measure(app, "1416 ChromaKey theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
