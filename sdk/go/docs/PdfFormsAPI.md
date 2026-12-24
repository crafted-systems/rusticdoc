# \PdfFormsAPI

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**Fields**](PdfFormsAPI.md#Fields) | **Post** /v1/pdf/forms/fields | List form fields
[**Fill**](PdfFormsAPI.md#Fill) | **Post** /v1/pdf/forms/fill | Fill a form
[**Overlay**](PdfFormsAPI.md#Overlay) | **Post** /v1/pdf/overlay | Overlay a PDF



## Fields

> []FieldSchema Fields(ctx).Files(files).Execute()

List form fields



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
	files := os.NewFile(1234, "some_file") // *os.File | The PDF whose form fields to list.

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfFormsAPI.Fields(context.Background()).Files(files).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfFormsAPI.Fields``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Fields`: []FieldSchema
	fmt.Fprintf(os.Stdout, "Response from `PdfFormsAPI.Fields`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiFieldsRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | ***os.File** | The PDF whose form fields to list. | 

### Return type

[**[]FieldSchema**](FieldSchema.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Fill

> *os.File Fill(ctx).Files(files).TemplateCtx(templateCtx).Data(data).Flatten(flatten).OutputFilename(outputFilename).StripAnnotations(stripAnnotations).Execute()

Fill a form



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
	files := os.NewFile(1234, "some_file") // *os.File | The PDF with form fields, and optionally tags in annotations.
	templateCtx := "templateCtx_example" // string | JSON object visible as `ctx`, sent as text. (optional)
	data := "data_example" // string | JSON object, sent as text or as a file; a field named `customer.name` takes that path. (optional)
	flatten := true // bool | Fix the values into the page content. (optional)
	outputFilename := "outputFilename_example" // string |  (optional)
	stripAnnotations := true // bool | Remove the annotations that carried tags. Default true. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfFormsAPI.Fill(context.Background()).Files(files).TemplateCtx(templateCtx).Data(data).Flatten(flatten).OutputFilename(outputFilename).StripAnnotations(stripAnnotations).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfFormsAPI.Fill``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Fill`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfFormsAPI.Fill`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiFillRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | ***os.File** | The PDF with form fields, and optionally tags in annotations. | 
 **templateCtx** | **string** | JSON object visible as &#x60;ctx&#x60;, sent as text. | 
 **data** | **string** | JSON object, sent as text or as a file; a field named &#x60;customer.name&#x60; takes that path. | 
 **flatten** | **bool** | Fix the values into the page content. | 
 **outputFilename** | **string** |  | 
 **stripAnnotations** | **bool** | Remove the annotations that carried tags. Default true. | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Overlay

> *os.File Overlay(ctx).Files(files).OutputFilename(outputFilename).Execute()

Overlay a PDF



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
	files := []*os.File{"TODO"} // []*os.File | Two PDFs: the base, then the overlay laid over it page by page.
	outputFilename := "outputFilename_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfFormsAPI.Overlay(context.Background()).Files(files).OutputFilename(outputFilename).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfFormsAPI.Overlay``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Overlay`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfFormsAPI.Overlay`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiOverlayRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | Two PDFs: the base, then the overlay laid over it page by page. | 
 **outputFilename** | **string** |  | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

