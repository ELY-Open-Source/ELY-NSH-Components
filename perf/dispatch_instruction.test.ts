import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2309 DispatchInstruction: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2309" } });
  await measure(app, "2309 DispatchInstruction theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
