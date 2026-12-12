import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0505 QrReceiveCode: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0505" } });
  await measure(app, "0505 QrReceiveCode theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
