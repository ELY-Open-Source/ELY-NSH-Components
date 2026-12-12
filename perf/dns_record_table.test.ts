import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1243 DnsRecordTable: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1243" } });
  await measure(app, "1243 DnsRecordTable theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
