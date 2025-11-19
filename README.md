# Time Lock Note

## Project Description
The Time Lock Note contract enables users to create and store time-locked notes on the Stellar blockchain. It allows creating notes with unique IDs and content that can be retrieved when needed. This provides a secure way to store notes that are permanently recorded. The contract uses minimal storage to keep costs affordable.

This contract is perfect for individuals, researchers, or organizations that want to store important notes permanently. By storing notes on the blockchain, you create a secure backup that cannot be lost even if your device is lost or damaged. The contract is ideal for important reminders, research notes, personal memos, or any scenario where you want to preserve notes permanently and access them from anywhere.

**Key Benefits:**
- **Permanent Storage**: Notes are stored permanently on the blockchain
- **No Data Loss**: Notes cannot be lost or accidentally deleted
- **Secure Backup**: Permanent backup even if device is lost
- **Global Access**: Access notes from any device or location
- **Decentralized**: No dependency on a central server or service
- **Cost-Effective**: Affordable storage for maintaining notes

![Contract Explorer](img/contract-explorer.png)

**Contract Address:** `CBTQFLZSVAETEJGVTXTGK26ACCPR3EAOOM4G67CREAVNQDA7NCL5DWAW`

**View on Stellar Expert:** [https://stellar.expert/explorer/testnet/contract/CBTQFLZSVAETEJGVTXTGK26ACCPR3EAOOM4G67CREAVNQDA7NCL5DWAW](https://stellar.expert/explorer/testnet/contract/CBTQFLZSVAETEJGVTXTGK26ACCPR3EAOOM4G67CREAVNQDA7NCL5DWAW)

## Features
- Simple getter function to retrieve notes
- Simple setter function to create notes
- Basic storage model using note ID to content mapping
- Minimal, gas-efficient logic

## Building the Contract

To build use:
```bash
stellar contract build
```

## Deploy to Testnet
Run:

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/project-40.wasm \
  --source-account alice \
  --network testnet \
  --alias project-40
```


