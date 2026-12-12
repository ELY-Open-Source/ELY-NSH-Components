import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2316 SystemLambda: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2316" } });
  await measure(app, "2316 SystemLambda theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
