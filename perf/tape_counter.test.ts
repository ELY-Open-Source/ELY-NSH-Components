import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0325 TapeCounter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0325" } });
  await measure(app, "0325 TapeCounter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0325 TAPECOUNTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
