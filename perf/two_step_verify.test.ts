import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1955 TwoStepVerify: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1955" } });
  await measure(app, "1955 TwoStepVerify theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
