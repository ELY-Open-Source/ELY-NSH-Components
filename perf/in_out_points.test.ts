import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1392 InOutPoints: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1392" } });
  await measure(app, "1392 InOutPoints theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
