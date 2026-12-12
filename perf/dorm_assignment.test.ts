import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1021 DormAssignment: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1021" } });
  await measure(app, "1021 DormAssignment theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
