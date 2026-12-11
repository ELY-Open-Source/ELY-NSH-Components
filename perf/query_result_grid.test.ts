import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1225 QueryResultGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1225" } });
  await measure(app, "1225 QueryResultGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1225 QUERYRESULTGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
