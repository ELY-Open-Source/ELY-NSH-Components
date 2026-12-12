import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1008 EnrollmentForm: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1008" } });
  await measure(app, "1008 EnrollmentForm theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
