import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0065 Kbd: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0065" } });
  await measure(app, "0065 Kbd theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
