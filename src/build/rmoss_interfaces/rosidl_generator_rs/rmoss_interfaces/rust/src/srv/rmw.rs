#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__SetColor_Request() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__SetColor_Request__init(msg: *mut SetColor_Request) -> bool;
    fn rmoss_interfaces__srv__SetColor_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetColor_Request>, size: usize) -> bool;
    fn rmoss_interfaces__srv__SetColor_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetColor_Request>);
    fn rmoss_interfaces__srv__SetColor_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetColor_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetColor_Request>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__SetColor_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetColor_Request {
    /// request
    pub color: u8,

}

impl SetColor_Request {

    // This constant is not documented.
    #[allow(missing_docs)]
    pub const RED: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const BLUE: u8 = 2;

}


impl Default for SetColor_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__SetColor_Request__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__SetColor_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetColor_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetColor_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetColor_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetColor_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetColor_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetColor_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/SetColor_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__SetColor_Request() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__SetColor_Response() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__SetColor_Response__init(msg: *mut SetColor_Response) -> bool;
    fn rmoss_interfaces__srv__SetColor_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetColor_Response>, size: usize) -> bool;
    fn rmoss_interfaces__srv__SetColor_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetColor_Response>);
    fn rmoss_interfaces__srv__SetColor_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetColor_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetColor_Response>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__SetColor_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetColor_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,

}



impl Default for SetColor_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__SetColor_Response__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__SetColor_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetColor_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetColor_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetColor_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetColor_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetColor_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetColor_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/SetColor_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__SetColor_Response() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__SetMode_Request() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__SetMode_Request__init(msg: *mut SetMode_Request) -> bool;
    fn rmoss_interfaces__srv__SetMode_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMode_Request>, size: usize) -> bool;
    fn rmoss_interfaces__srv__SetMode_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMode_Request>);
    fn rmoss_interfaces__srv__SetMode_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMode_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMode_Request>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__SetMode_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMode_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub mode: i32,

}



impl Default for SetMode_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__SetMode_Request__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__SetMode_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMode_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetMode_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetMode_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetMode_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMode_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMode_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/SetMode_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__SetMode_Request() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__SetMode_Response() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__SetMode_Response__init(msg: *mut SetMode_Response) -> bool;
    fn rmoss_interfaces__srv__SetMode_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMode_Response>, size: usize) -> bool;
    fn rmoss_interfaces__srv__SetMode_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMode_Response>);
    fn rmoss_interfaces__srv__SetMode_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMode_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMode_Response>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__SetMode_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMode_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,

}



impl Default for SetMode_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__SetMode_Response__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__SetMode_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMode_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetMode_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetMode_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__SetMode_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMode_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMode_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/SetMode_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__SetMode_Response() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetMode_Request() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__GetMode_Request__init(msg: *mut GetMode_Request) -> bool;
    fn rmoss_interfaces__srv__GetMode_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMode_Request>, size: usize) -> bool;
    fn rmoss_interfaces__srv__GetMode_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMode_Request>);
    fn rmoss_interfaces__srv__GetMode_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMode_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMode_Request>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__GetMode_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMode_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetMode_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__GetMode_Request__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__GetMode_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMode_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetMode_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetMode_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetMode_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMode_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMode_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/GetMode_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetMode_Request() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetMode_Response() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__GetMode_Response__init(msg: *mut GetMode_Response) -> bool;
    fn rmoss_interfaces__srv__GetMode_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMode_Response>, size: usize) -> bool;
    fn rmoss_interfaces__srv__GetMode_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMode_Response>);
    fn rmoss_interfaces__srv__GetMode_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMode_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMode_Response>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__GetMode_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMode_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub mode: i32,

}



impl Default for GetMode_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__GetMode_Response__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__GetMode_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMode_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetMode_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetMode_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetMode_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMode_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMode_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/GetMode_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetMode_Response() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetCameraInfo_Request() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__GetCameraInfo_Request__init(msg: *mut GetCameraInfo_Request) -> bool;
    fn rmoss_interfaces__srv__GetCameraInfo_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCameraInfo_Request>, size: usize) -> bool;
    fn rmoss_interfaces__srv__GetCameraInfo_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCameraInfo_Request>);
    fn rmoss_interfaces__srv__GetCameraInfo_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCameraInfo_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCameraInfo_Request>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__GetCameraInfo_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCameraInfo_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetCameraInfo_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__GetCameraInfo_Request__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__GetCameraInfo_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCameraInfo_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetCameraInfo_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetCameraInfo_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetCameraInfo_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCameraInfo_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCameraInfo_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/GetCameraInfo_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetCameraInfo_Request() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetCameraInfo_Response() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__GetCameraInfo_Response__init(msg: *mut GetCameraInfo_Response) -> bool;
    fn rmoss_interfaces__srv__GetCameraInfo_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCameraInfo_Response>, size: usize) -> bool;
    fn rmoss_interfaces__srv__GetCameraInfo_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCameraInfo_Response>);
    fn rmoss_interfaces__srv__GetCameraInfo_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCameraInfo_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCameraInfo_Response>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__GetCameraInfo_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCameraInfo_Response {
    /// The camera_info to store
    pub camera_info: sensor_msgs::msg::rmw::CameraInfo,


    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,

}



impl Default for GetCameraInfo_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__GetCameraInfo_Response__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__GetCameraInfo_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCameraInfo_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetCameraInfo_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetCameraInfo_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetCameraInfo_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCameraInfo_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCameraInfo_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/GetCameraInfo_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetCameraInfo_Response() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetTaskStatus_Request() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__GetTaskStatus_Request__init(msg: *mut GetTaskStatus_Request) -> bool;
    fn rmoss_interfaces__srv__GetTaskStatus_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetTaskStatus_Request>, size: usize) -> bool;
    fn rmoss_interfaces__srv__GetTaskStatus_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetTaskStatus_Request>);
    fn rmoss_interfaces__srv__GetTaskStatus_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetTaskStatus_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetTaskStatus_Request>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__GetTaskStatus_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetTaskStatus_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetTaskStatus_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__GetTaskStatus_Request__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__GetTaskStatus_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetTaskStatus_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetTaskStatus_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetTaskStatus_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetTaskStatus_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetTaskStatus_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetTaskStatus_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/GetTaskStatus_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetTaskStatus_Request() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetTaskStatus_Response() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__GetTaskStatus_Response__init(msg: *mut GetTaskStatus_Response) -> bool;
    fn rmoss_interfaces__srv__GetTaskStatus_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetTaskStatus_Response>, size: usize) -> bool;
    fn rmoss_interfaces__srv__GetTaskStatus_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetTaskStatus_Response>);
    fn rmoss_interfaces__srv__GetTaskStatus_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetTaskStatus_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetTaskStatus_Response>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__GetTaskStatus_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetTaskStatus_Response {
    /// response data
    pub status: u8,

}

impl GetTaskStatus_Response {

    // This constant is not documented.
    #[allow(missing_docs)]
    pub const RUNNING: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const IDLE: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const ERROR: u8 = 3;

}


impl Default for GetTaskStatus_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__GetTaskStatus_Response__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__GetTaskStatus_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetTaskStatus_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetTaskStatus_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetTaskStatus_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__GetTaskStatus_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetTaskStatus_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetTaskStatus_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/GetTaskStatus_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__GetTaskStatus_Response() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__ControlTask_Request() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__ControlTask_Request__init(msg: *mut ControlTask_Request) -> bool;
    fn rmoss_interfaces__srv__ControlTask_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ControlTask_Request>, size: usize) -> bool;
    fn rmoss_interfaces__srv__ControlTask_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ControlTask_Request>);
    fn rmoss_interfaces__srv__ControlTask_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ControlTask_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<ControlTask_Request>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__ControlTask_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ControlTask_Request {
    /// request fields
    pub cmd: u8,

}

impl ControlTask_Request {

    // This constant is not documented.
    #[allow(missing_docs)]
    pub const START: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const STOP: u8 = 2;

}


impl Default for ControlTask_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__ControlTask_Request__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__ControlTask_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ControlTask_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ControlTask_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ControlTask_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ControlTask_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ControlTask_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ControlTask_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/ControlTask_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__ControlTask_Request() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__ControlTask_Response() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__ControlTask_Response__init(msg: *mut ControlTask_Response) -> bool;
    fn rmoss_interfaces__srv__ControlTask_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ControlTask_Response>, size: usize) -> bool;
    fn rmoss_interfaces__srv__ControlTask_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ControlTask_Response>);
    fn rmoss_interfaces__srv__ControlTask_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ControlTask_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<ControlTask_Response>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__ControlTask_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ControlTask_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,

}



impl Default for ControlTask_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__ControlTask_Response__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__ControlTask_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ControlTask_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ControlTask_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ControlTask_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ControlTask_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ControlTask_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ControlTask_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/ControlTask_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__ControlTask_Response() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__ExchangeAmmon_Request() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__ExchangeAmmon_Request__init(msg: *mut ExchangeAmmon_Request) -> bool;
    fn rmoss_interfaces__srv__ExchangeAmmon_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ExchangeAmmon_Request>, size: usize) -> bool;
    fn rmoss_interfaces__srv__ExchangeAmmon_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ExchangeAmmon_Request>);
    fn rmoss_interfaces__srv__ExchangeAmmon_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ExchangeAmmon_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<ExchangeAmmon_Request>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__ExchangeAmmon_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ExchangeAmmon_Request {
    /// Request message
    pub robot_name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub ammo_amount: i32,

}



impl Default for ExchangeAmmon_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__ExchangeAmmon_Request__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__ExchangeAmmon_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ExchangeAmmon_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ExchangeAmmon_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ExchangeAmmon_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ExchangeAmmon_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ExchangeAmmon_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ExchangeAmmon_Request where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/ExchangeAmmon_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__ExchangeAmmon_Request() }
  }
}


#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__ExchangeAmmon_Response() -> *const std::ffi::c_void;
}

#[link(name = "rmoss_interfaces__rosidl_generator_c")]
extern "C" {
    fn rmoss_interfaces__srv__ExchangeAmmon_Response__init(msg: *mut ExchangeAmmon_Response) -> bool;
    fn rmoss_interfaces__srv__ExchangeAmmon_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ExchangeAmmon_Response>, size: usize) -> bool;
    fn rmoss_interfaces__srv__ExchangeAmmon_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ExchangeAmmon_Response>);
    fn rmoss_interfaces__srv__ExchangeAmmon_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ExchangeAmmon_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<ExchangeAmmon_Response>) -> bool;
}

// Corresponds to rmoss_interfaces__srv__ExchangeAmmon_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ExchangeAmmon_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for ExchangeAmmon_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !rmoss_interfaces__srv__ExchangeAmmon_Response__init(&mut msg as *mut _) {
        panic!("Call to rmoss_interfaces__srv__ExchangeAmmon_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ExchangeAmmon_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ExchangeAmmon_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ExchangeAmmon_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { rmoss_interfaces__srv__ExchangeAmmon_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ExchangeAmmon_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ExchangeAmmon_Response where Self: Sized {
  const TYPE_NAME: &'static str = "rmoss_interfaces/srv/ExchangeAmmon_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__rmoss_interfaces__srv__ExchangeAmmon_Response() }
  }
}






#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__SetColor() -> *const std::ffi::c_void;
}

// Corresponds to rmoss_interfaces__srv__SetColor
#[allow(missing_docs, non_camel_case_types)]
pub struct SetColor;

impl rosidl_runtime_rs::Service for SetColor {
    type Request = SetColor_Request;
    type Response = SetColor_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__SetColor() }
    }
}




#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__SetMode() -> *const std::ffi::c_void;
}

// Corresponds to rmoss_interfaces__srv__SetMode
#[allow(missing_docs, non_camel_case_types)]
pub struct SetMode;

impl rosidl_runtime_rs::Service for SetMode {
    type Request = SetMode_Request;
    type Response = SetMode_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__SetMode() }
    }
}




#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__GetMode() -> *const std::ffi::c_void;
}

// Corresponds to rmoss_interfaces__srv__GetMode
#[allow(missing_docs, non_camel_case_types)]
pub struct GetMode;

impl rosidl_runtime_rs::Service for GetMode {
    type Request = GetMode_Request;
    type Response = GetMode_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__GetMode() }
    }
}




#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__GetCameraInfo() -> *const std::ffi::c_void;
}

// Corresponds to rmoss_interfaces__srv__GetCameraInfo
#[allow(missing_docs, non_camel_case_types)]
pub struct GetCameraInfo;

impl rosidl_runtime_rs::Service for GetCameraInfo {
    type Request = GetCameraInfo_Request;
    type Response = GetCameraInfo_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__GetCameraInfo() }
    }
}




#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__GetTaskStatus() -> *const std::ffi::c_void;
}

// Corresponds to rmoss_interfaces__srv__GetTaskStatus
#[allow(missing_docs, non_camel_case_types)]
pub struct GetTaskStatus;

impl rosidl_runtime_rs::Service for GetTaskStatus {
    type Request = GetTaskStatus_Request;
    type Response = GetTaskStatus_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__GetTaskStatus() }
    }
}




#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__ControlTask() -> *const std::ffi::c_void;
}

// Corresponds to rmoss_interfaces__srv__ControlTask
#[allow(missing_docs, non_camel_case_types)]
pub struct ControlTask;

impl rosidl_runtime_rs::Service for ControlTask {
    type Request = ControlTask_Request;
    type Response = ControlTask_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__ControlTask() }
    }
}




#[link(name = "rmoss_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__ExchangeAmmon() -> *const std::ffi::c_void;
}

// Corresponds to rmoss_interfaces__srv__ExchangeAmmon
#[allow(missing_docs, non_camel_case_types)]
pub struct ExchangeAmmon;

impl rosidl_runtime_rs::Service for ExchangeAmmon {
    type Request = ExchangeAmmon_Request;
    type Response = ExchangeAmmon_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__rmoss_interfaces__srv__ExchangeAmmon() }
    }
}


