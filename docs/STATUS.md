# Status

Open items. [Known limits](https://rusticdoc.com/docs/project/known-limits/) lists every limit of the service.

## To verify

| Area | To do |
|---|---|
| Office for Windows | Open the output in Word, Excel and PowerPoint for Windows |
| Placeholder pictures | Open them in Word, Excel and PowerPoint |
| Adobe Acrobat | Open filled forms, signed files and renewed timestamps in Acrobat and Acrobat Reader |
| Renewed timestamps | Validate a renewed file with pyHanko |
| Barcode scanners | Scan the codes with a hardware or phone reader |
| Macros and OLE objects | Test their removal on working macros made in Office |
| Hardware key modules | Sign with a key in a hardware PKCS#11 module |
| Load | Load test large documents across several replicas |
| Smaller setups | Find a safe CPU minimum and container size below 6 GiB |

## To build

- Publish the SDK packages for TypeScript, Python and Go.
- Signing keys in a cloud KMS, and encrypted key files.

## Open issues

- LibreOffice's PDFs differ between amd64 and arm64 by hundredths of a point, so golden PDFs match byte for byte across the two only for output the service writes itself.
- A PowerPoint loop across two paragraphs gives four paragraphs instead of three.
- A compromised LibreOffice runs as the service's user. It can't read the service's secrets or memory, but it can see other requests' temporary files.
- Grype reports findings in the image's Debian packages that Debian hasn't fixed. CI fails when a fix ships that the image lacks, and `.grype.yaml` lists the curl findings the backported curl already fixes.
