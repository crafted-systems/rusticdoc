# FontSchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Family** | **string** |  | 
**File** | **string** | The file&#39;s base name. | 
**Id** | Pointer to **NullableString** | The stored font this face belongs to, for deleting it. Absent for fonts in the image or the mounted directory. | [optional] 
**Mounted** | **bool** | True when it came from the mounted fonts directory. | 
**Style** | **string** |  | 
**Weight** | **int32** |  | 

## Methods

### NewFontSchema

`func NewFontSchema(family string, file string, mounted bool, style string, weight int32, ) *FontSchema`

NewFontSchema instantiates a new FontSchema object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewFontSchemaWithDefaults

`func NewFontSchemaWithDefaults() *FontSchema`

NewFontSchemaWithDefaults instantiates a new FontSchema object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetFamily

`func (o *FontSchema) GetFamily() string`

GetFamily returns the Family field if non-nil, zero value otherwise.

### GetFamilyOk

`func (o *FontSchema) GetFamilyOk() (*string, bool)`

GetFamilyOk returns a tuple with the Family field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFamily

`func (o *FontSchema) SetFamily(v string)`

SetFamily sets Family field to given value.


### GetFile

`func (o *FontSchema) GetFile() string`

GetFile returns the File field if non-nil, zero value otherwise.

### GetFileOk

`func (o *FontSchema) GetFileOk() (*string, bool)`

GetFileOk returns a tuple with the File field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFile

`func (o *FontSchema) SetFile(v string)`

SetFile sets File field to given value.


### GetId

`func (o *FontSchema) GetId() string`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *FontSchema) GetIdOk() (*string, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *FontSchema) SetId(v string)`

SetId sets Id field to given value.

### HasId

`func (o *FontSchema) HasId() bool`

HasId returns a boolean if a field has been set.

### SetIdNil

`func (o *FontSchema) SetIdNil(b bool)`

 SetIdNil sets the value for Id to be an explicit nil

### UnsetId
`func (o *FontSchema) UnsetId()`

UnsetId ensures that no value is present for Id, not even an explicit nil
### GetMounted

`func (o *FontSchema) GetMounted() bool`

GetMounted returns the Mounted field if non-nil, zero value otherwise.

### GetMountedOk

`func (o *FontSchema) GetMountedOk() (*bool, bool)`

GetMountedOk returns a tuple with the Mounted field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMounted

`func (o *FontSchema) SetMounted(v bool)`

SetMounted sets Mounted field to given value.


### GetStyle

`func (o *FontSchema) GetStyle() string`

GetStyle returns the Style field if non-nil, zero value otherwise.

### GetStyleOk

`func (o *FontSchema) GetStyleOk() (*string, bool)`

GetStyleOk returns a tuple with the Style field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStyle

`func (o *FontSchema) SetStyle(v string)`

SetStyle sets Style field to given value.


### GetWeight

`func (o *FontSchema) GetWeight() int32`

GetWeight returns the Weight field if non-nil, zero value otherwise.

### GetWeightOk

`func (o *FontSchema) GetWeightOk() (*int32, bool)`

GetWeightOk returns a tuple with the Weight field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetWeight

`func (o *FontSchema) SetWeight(v int32)`

SetWeight sets Weight field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


