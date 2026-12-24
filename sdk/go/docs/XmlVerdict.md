# XmlVerdict

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Report** | **string** | The validator&#39;s report, as it sent it. | 
**Valid** | **bool** | True when the document passes. | 

## Methods

### NewXmlVerdict

`func NewXmlVerdict(report string, valid bool, ) *XmlVerdict`

NewXmlVerdict instantiates a new XmlVerdict object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewXmlVerdictWithDefaults

`func NewXmlVerdictWithDefaults() *XmlVerdict`

NewXmlVerdictWithDefaults instantiates a new XmlVerdict object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetReport

`func (o *XmlVerdict) GetReport() string`

GetReport returns the Report field if non-nil, zero value otherwise.

### GetReportOk

`func (o *XmlVerdict) GetReportOk() (*string, bool)`

GetReportOk returns a tuple with the Report field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetReport

`func (o *XmlVerdict) SetReport(v string)`

SetReport sets Report field to given value.


### GetValid

`func (o *XmlVerdict) GetValid() bool`

GetValid returns the Valid field if non-nil, zero value otherwise.

### GetValidOk

`func (o *XmlVerdict) GetValidOk() (*bool, bool)`

GetValidOk returns a tuple with the Valid field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetValid

`func (o *XmlVerdict) SetValid(v bool)`

SetValid sets Valid field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


