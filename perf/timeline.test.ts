import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0151 Timeline: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0151" } });
  await measure(app, "0151 Timeline theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
