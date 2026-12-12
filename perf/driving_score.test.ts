import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1722 DrivingScore: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1722" } });
  await measure(app, "1722 DrivingScore theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
