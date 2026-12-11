import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0512 TransferTemplateList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0512" } });
  await measure(app, "0512 TransferTemplateList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0512 TRANSFERTEMPLATELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
