import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2311 ContingencyList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2311" } });
  await measure(app, "2311 ContingencyList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2311 CONTINGENCYLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
