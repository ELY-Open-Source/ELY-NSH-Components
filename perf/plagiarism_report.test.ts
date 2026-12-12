import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0985 PlagiarismReport: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0985" } });
  await measure(app, "0985 PlagiarismReport theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
