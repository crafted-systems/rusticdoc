# \ConvertAPI

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**Convert**](ConvertAPI.md#Convert) | **Post** /v1/convert | Convert documents
[**XmlAsic**](ConvertAPI.md#XmlAsic) | **Post** /v1/xml/asic | Make an ASiC-E container
[**XmlSign**](ConvertAPI.md#XmlSign) | **Post** /v1/xml/sign | Sign XML
[**XmlValidate**](ConvertAPI.md#XmlValidate) | **Post** /v1/xml/validate | Check invoice XML



## Convert

> *os.File Convert(ctx).Files(files).AssetLibrary(assetLibrary).AssetLibraryHash(assetLibraryHash).Assets(assets).FitToWidth(fitToWidth).FontLibrary(fontLibrary).FontLibraryHash(fontLibraryHash).HtmlEngine(htmlEngine).Landscape(landscape).Margin(margin).Merge(merge).NativePageRanges(nativePageRanges).OutputFilename(outputFilename).PaperSize(paperSize).Password(password).Pdfa(pdfa).Pdfua(pdfua).To(to).Execute()

Convert documents



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | One or more documents.
	assetLibrary := os.NewFile(1234, "some_file") // *os.File | A ZIP of images and stylesheets for this request's HTML pages to name, as an upload to `/v1/assets`. A name in it wins over a mounted or a stored one. (optional)
	assetLibraryHash := "assetLibraryHash_example" // string | The hex SHA-256 of an `assetLibrary` this caller sent recently, in place of the file. (optional)
	assets := []*os.File{"TODO"} // []*os.File | Images (PNG, JPEG, GIF, SVG, WebP), stylesheets and fonts an HTML page names by file name, as in `<img src=\\\"logo.png\\\">`. Every stylesheet applies to the whole page. Nothing is fetched from anywhere else. (optional)
	fitToWidth := true // bool | Scale each spreadsheet so its columns fit the page width, on as many pages down as it needs. Cannot be sent with `singlePageSheets`. (optional)
	fontLibrary := os.NewFile(1234, "some_file") // *os.File | A ZIP of TTF, OTF and TTC fonts for this request alone, at most 200 of them, as an upload to `/v1/fonts`. Cannot be sent with `fonts`. (optional)
	fontLibraryHash := "fontLibraryHash_example" // string | The hex SHA-256 of a `fontLibrary` this caller sent recently, in place of the file. (optional)
	htmlEngine := "htmlEngine_example" // string | What turns HTML into PDF: `fagus` (default), a layout engine with no browser and no network, or `libreoffice`. (optional)
	landscape := true // bool | Turn every page to landscape. With `paperSize`, the paper is turned. In HTML, an `@page { size }` rule wins unless `paperSize` is sent. (optional)
	margin := "margin_example" // string | The margins of every page, over the document's own: one to four lengths in the order of the CSS `margin` shorthand. Presentations keep theirs. (optional)
	merge := true // bool | Merge several inputs into one PDF instead of returning a ZIP. (optional)
	nativePageRanges := "nativePageRanges_example" // string |  (optional)
	outputFilename := "outputFilename_example" // string |  (optional)
	paperSize := "paperSize_example" // string | The size of every page, over the document's own page setup or `@page` rules: `A3`, `A4`, `A5`, `B4`, `B5`, `JIS-B4`, `JIS-B5`, `Letter`, `Legal`, `Ledger` or `Tabloid`, or a width and height in `mm`, `cm`, `in`, `pt` or `px`. Presentations keep their slide size. (optional)
	password := "password_example" // string | Opens a protected input. (optional)
	pdfa := "pdfa_example" // string | PDF/A level: `PDF/A-1b`, `PDF/A-2b`, `PDF/A-2u`, `PDF/A-3b`, `PDF/A-3u`, `PDF/A-4`. (optional)
	pdfua := "pdfua_example" // string | Export as PDF/UA: `true` or `PDF/UA-1`, or `PDF/UA-2`, which is PDF 2.0 and goes with `PDF/A-4` only. (optional)
	to := "to_example" // string | Output format: `pdf`, `docx`, `xlsx`, `pptx`, `odt`, `ods`, `odp`, `html` (images inside), `txt` or `eml` (an email ready to send). Default `pdf`. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.ConvertAPI.Convert(context.Background()).Files(files).AssetLibrary(assetLibrary).AssetLibraryHash(assetLibraryHash).Assets(assets).FitToWidth(fitToWidth).FontLibrary(fontLibrary).FontLibraryHash(fontLibraryHash).HtmlEngine(htmlEngine).Landscape(landscape).Margin(margin).Merge(merge).NativePageRanges(nativePageRanges).OutputFilename(outputFilename).PaperSize(paperSize).Password(password).Pdfa(pdfa).Pdfua(pdfua).To(to).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `ConvertAPI.Convert``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Convert`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `ConvertAPI.Convert`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiConvertRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | One or more documents. | 
 **assetLibrary** | ***os.File** | A ZIP of images and stylesheets for this request&#39;s HTML pages to name, as an upload to &#x60;/v1/assets&#x60;. A name in it wins over a mounted or a stored one. | 
 **assetLibraryHash** | **string** | The hex SHA-256 of an &#x60;assetLibrary&#x60; this caller sent recently, in place of the file. | 
 **assets** | **[]*os.File** | Images (PNG, JPEG, GIF, SVG, WebP), stylesheets and fonts an HTML page names by file name, as in &#x60;&lt;img src&#x3D;\\\&quot;logo.png\\\&quot;&gt;&#x60;. Every stylesheet applies to the whole page. Nothing is fetched from anywhere else. | 
 **fitToWidth** | **bool** | Scale each spreadsheet so its columns fit the page width, on as many pages down as it needs. Cannot be sent with &#x60;singlePageSheets&#x60;. | 
 **fontLibrary** | ***os.File** | A ZIP of TTF, OTF and TTC fonts for this request alone, at most 200 of them, as an upload to &#x60;/v1/fonts&#x60;. Cannot be sent with &#x60;fonts&#x60;. | 
 **fontLibraryHash** | **string** | The hex SHA-256 of a &#x60;fontLibrary&#x60; this caller sent recently, in place of the file. | 
 **htmlEngine** | **string** | What turns HTML into PDF: &#x60;fagus&#x60; (default), a layout engine with no browser and no network, or &#x60;libreoffice&#x60;. | 
 **landscape** | **bool** | Turn every page to landscape. With &#x60;paperSize&#x60;, the paper is turned. In HTML, an &#x60;@page { size }&#x60; rule wins unless &#x60;paperSize&#x60; is sent. | 
 **margin** | **string** | The margins of every page, over the document&#39;s own: one to four lengths in the order of the CSS &#x60;margin&#x60; shorthand. Presentations keep theirs. | 
 **merge** | **bool** | Merge several inputs into one PDF instead of returning a ZIP. | 
 **nativePageRanges** | **string** |  | 
 **outputFilename** | **string** |  | 
 **paperSize** | **string** | The size of every page, over the document&#39;s own page setup or &#x60;@page&#x60; rules: &#x60;A3&#x60;, &#x60;A4&#x60;, &#x60;A5&#x60;, &#x60;B4&#x60;, &#x60;B5&#x60;, &#x60;JIS-B4&#x60;, &#x60;JIS-B5&#x60;, &#x60;Letter&#x60;, &#x60;Legal&#x60;, &#x60;Ledger&#x60; or &#x60;Tabloid&#x60;, or a width and height in &#x60;mm&#x60;, &#x60;cm&#x60;, &#x60;in&#x60;, &#x60;pt&#x60; or &#x60;px&#x60;. Presentations keep their slide size. | 
 **password** | **string** | Opens a protected input. | 
 **pdfa** | **string** | PDF/A level: &#x60;PDF/A-1b&#x60;, &#x60;PDF/A-2b&#x60;, &#x60;PDF/A-2u&#x60;, &#x60;PDF/A-3b&#x60;, &#x60;PDF/A-3u&#x60;, &#x60;PDF/A-4&#x60;. | 
 **pdfua** | **string** | Export as PDF/UA: &#x60;true&#x60; or &#x60;PDF/UA-1&#x60;, or &#x60;PDF/UA-2&#x60;, which is PDF 2.0 and goes with &#x60;PDF/A-4&#x60; only. | 
 **to** | **string** | Output format: &#x60;pdf&#x60;, &#x60;docx&#x60;, &#x60;xlsx&#x60;, &#x60;pptx&#x60;, &#x60;odt&#x60;, &#x60;ods&#x60;, &#x60;odp&#x60;, &#x60;html&#x60; (images inside), &#x60;txt&#x60; or &#x60;eml&#x60; (an email ready to send). Default &#x60;pdf&#x60;. | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/octet-stream, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## XmlAsic

> *os.File XmlAsic(ctx).Files(files).Level(level).OutputFilename(outputFilename).SigningKey(signingKey).Execute()

Make an ASiC-E container



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | The files the container holds, signed together, such as an invoice XML and its PDF. Each needs its own plain file name.
	level := "level_example" // string | `b-b` or `b-t`, as for `/v1/xml/sign`. (optional)
	outputFilename := "outputFilename_example" // string | File name of the container, without `.asice`. Default the first file's name. (optional)
	signingKey := "signingKey_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.ConvertAPI.XmlAsic(context.Background()).Files(files).Level(level).OutputFilename(outputFilename).SigningKey(signingKey).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `ConvertAPI.XmlAsic``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `XmlAsic`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `ConvertAPI.XmlAsic`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiXmlAsicRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | The files the container holds, signed together, such as an invoice XML and its PDF. Each needs its own plain file name. | 
 **level** | **string** | &#x60;b-b&#x60; or &#x60;b-t&#x60;, as for &#x60;/v1/xml/sign&#x60;. | 
 **outputFilename** | **string** | File name of the container, without &#x60;.asice&#x60;. Default the first file&#39;s name. | 
 **signingKey** | **string** |  | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/vnd.etsi.asic-e+zip, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## XmlSign

> *os.File XmlSign(ctx).Files(files).Level(level).OutputFilename(outputFilename).SigningKey(signingKey).Execute()

Sign XML



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := os.NewFile(1234, "some_file") // *os.File | One XML document. A UBL invoice or credit note takes the signature in its signature extension; other XML, as the root's last child. A CII invoice or Order-X order has no place for one: put it in an ASiC-E container with `/v1/xml/asic`.
	level := "level_example" // string | `b-b` or `b-t` (with an RFC 3161 timestamp). Default the service's `RUSTICDOC_SIGNING_LEVEL`, and `b-t` when that goes further. (optional)
	outputFilename := "outputFilename_example" // string |  (optional)
	signingKey := "signingKey_example" // string | A named key instead of the default one. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.ConvertAPI.XmlSign(context.Background()).Files(files).Level(level).OutputFilename(outputFilename).SigningKey(signingKey).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `ConvertAPI.XmlSign``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `XmlSign`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `ConvertAPI.XmlSign`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiXmlSignRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | ***os.File** | One XML document. A UBL invoice or credit note takes the signature in its signature extension; other XML, as the root&#39;s last child. A CII invoice or Order-X order has no place for one: put it in an ASiC-E container with &#x60;/v1/xml/asic&#x60;. | 
 **level** | **string** | &#x60;b-b&#x60; or &#x60;b-t&#x60; (with an RFC 3161 timestamp). Default the service&#39;s &#x60;RUSTICDOC_SIGNING_LEVEL&#x60;, and &#x60;b-t&#x60; when that goes further. | 
 **outputFilename** | **string** |  | 
 **signingKey** | **string** | A named key instead of the default one. | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/xml, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## XmlValidate

> XmlVerdict XmlValidate(ctx).Files(files).Execute()

Check invoice XML



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := os.NewFile(1234, "some_file") // *os.File | One invoice or order XML, in CII or UBL syntax. A hybrid PDF is sent on when the validator reads PDFs, as the Mustang one does.

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.ConvertAPI.XmlValidate(context.Background()).Files(files).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `ConvertAPI.XmlValidate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `XmlValidate`: XmlVerdict
	fmt.Fprintf(os.Stdout, "Response from `ConvertAPI.XmlValidate`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiXmlValidateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | ***os.File** | One invoice or order XML, in CII or UBL syntax. A hybrid PDF is sent on when the validator reads PDFs, as the Mustang one does. | 

### Return type

[**XmlVerdict**](XmlVerdict.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

