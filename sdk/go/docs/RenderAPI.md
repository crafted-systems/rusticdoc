# \RenderAPI

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**Batch**](RenderAPI.md#Batch) | **Post** /v1/render/batch | Render a batch
[**Render**](RenderAPI.md#Render) | **Post** /v1/render | Render a template
[**Validate**](RenderAPI.md#Validate) | **Post** /v1/templates/validate | Validate a template



## Batch

> *os.File Batch(ctx).RenderJson(renderJson).XRusticdocWebhookUrl(xRusticdocWebhookUrl).Prefer(prefer).Execute()

Render a batch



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
	renderJson := *openapiclient.NewRenderJson("invoice") // RenderJson | 
	xRusticdocWebhookUrl := "xRusticdocWebhookUrl_example" // string | Deliver the ZIP here instead of in the response (optional)
	prefer := "prefer_example" // string | `respond-async` to run in the background and answer 202 (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.RenderAPI.Batch(context.Background()).RenderJson(renderJson).XRusticdocWebhookUrl(xRusticdocWebhookUrl).Prefer(prefer).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `RenderAPI.Batch``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Batch`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `RenderAPI.Batch`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiBatchRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **renderJson** | [**RenderJson**](RenderJson.md) |  | 
 **xRusticdocWebhookUrl** | **string** | Deliver the ZIP here instead of in the response | 
 **prefer** | **string** | &#x60;respond-async&#x60; to run in the background and answer 202 | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: application/json, multipart/form-data
- **Accept**: application/zip, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Render

> *os.File Render(ctx).RenderJson(renderJson).XRusticdocWebhookUrl(xRusticdocWebhookUrl).XRusticdocWebhookErrorUrl(xRusticdocWebhookErrorUrl).Prefer(prefer).Execute()

Render a template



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
	renderJson := *openapiclient.NewRenderJson("invoice") // RenderJson | 
	xRusticdocWebhookUrl := "xRusticdocWebhookUrl_example" // string | Deliver the result here instead of in the response (optional)
	xRusticdocWebhookErrorUrl := "xRusticdocWebhookErrorUrl_example" // string | Deliver failures here as JSON (optional)
	prefer := "prefer_example" // string | `respond-async` to run in the background and answer 202 (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.RenderAPI.Render(context.Background()).RenderJson(renderJson).XRusticdocWebhookUrl(xRusticdocWebhookUrl).XRusticdocWebhookErrorUrl(xRusticdocWebhookErrorUrl).Prefer(prefer).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `RenderAPI.Render``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Render`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `RenderAPI.Render`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiRenderRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **renderJson** | [**RenderJson**](RenderJson.md) |  | 
 **xRusticdocWebhookUrl** | **string** | Deliver the result here instead of in the response | 
 **xRusticdocWebhookErrorUrl** | **string** | Deliver failures here as JSON | 
 **prefer** | **string** | &#x60;respond-async&#x60; to run in the background and answer 202 | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: application/json, multipart/form-data
- **Accept**: application/octet-stream, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Validate

> Validation Validate(ctx).RenderJson(renderJson).Execute()

Validate a template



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
	renderJson := *openapiclient.NewRenderJson("invoice") // RenderJson | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.RenderAPI.Validate(context.Background()).RenderJson(renderJson).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `RenderAPI.Validate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Validate`: Validation
	fmt.Fprintf(os.Stdout, "Response from `RenderAPI.Validate`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiValidateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **renderJson** | [**RenderJson**](RenderJson.md) |  | 

### Return type

[**Validation**](Validation.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: application/json, multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

