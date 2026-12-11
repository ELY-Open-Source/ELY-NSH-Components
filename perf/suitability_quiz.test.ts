import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0445 SuitabilityQuiz: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0445" } });
  await measure(app, "0445 SuitabilityQuiz mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0445 SUITABILITYQUIZ");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
