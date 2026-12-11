import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0694 CustomerList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0694" } });
  await measure(app, "0694 CustomerList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0694 CUSTOMERLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
