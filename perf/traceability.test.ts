import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2234 Traceability: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2234" } });
  await measure(app, "2234 Traceability theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
