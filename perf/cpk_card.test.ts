import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2243 CpkCard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2243" } });
  await measure(app, "2243 CpkCard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
