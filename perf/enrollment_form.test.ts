import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1008 EnrollmentForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1008" } });
  await measure(app, "1008 EnrollmentForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1008 ENROLLMENTFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
