import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1185 FlakyTestList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1185" } });
  await measure(app, "1185 FlakyTestList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1185 FLAKYTESTLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
