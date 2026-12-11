import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1204 ErrorGroupList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1204" } });
  await measure(app, "1204 ErrorGroupList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1204 ERRORGROUPLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
