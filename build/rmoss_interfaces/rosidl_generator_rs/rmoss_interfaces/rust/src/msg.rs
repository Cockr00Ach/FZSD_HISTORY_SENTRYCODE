#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



// Corresponds to rmoss_interfaces__msg__RefereeCmd
/// msg for cmd in referee system

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RefereeCmd {

    // This member is not documented.
    #[allow(missing_docs)]
    pub cmd: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub robot_name: std::string::String,

}

impl RefereeCmd {
    /// system cmd: transit to PREPARATION stage
    pub const START_PREPARATION: u8 = 0;

    /// system cmd: transit to SELF_CHECKING stage
    pub const START_SELF_CHECKING: u8 = 1;

    /// system cmd: transit to RUNNING stage
    pub const START_GAME: u8 = 2;

    /// system cmd: transit to GAME_OVER stage
    pub const STOP_GAME: u8 = 3;

    /// control robot cmd: kill robot with robot_name
    pub const KILL_ROBOT: u8 = 4;

    /// control robot cmd: revive robot with robot_name
    pub const REVIVE_ROBOT: u8 = 5;

    /// deprecate constant definition (don't use them)
    pub const PREPARATION: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const SELF_CHECKING: u8 = 1;

}


impl Default for RefereeCmd {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RefereeCmd::default())
  }
}

impl rosidl_runtime_rs::Message for RefereeCmd {
  type RmwMsg = super::msg::rmw::RefereeCmd;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        cmd: msg.cmd,
        robot_name: msg.robot_name.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      cmd: msg.cmd,
        robot_name: msg.robot_name.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      cmd: msg.cmd,
      robot_name: msg.robot_name.to_string(),
    }
  }
}


// Corresponds to rmoss_interfaces__msg__GameStatus
/// msg for referee system
/// game status

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GameStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub status: u8,

    /// game time
    /// seconds
    pub total_time: i32,

    /// seconds
    pub current_time: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub result: u8,

}

impl GameStatus {
    /// preparation stage (free control for robot, disable referee system)
    pub const PREPARATION: u8 = 0;

    /// referee system self-checking stage (unable to control robot, and
    /// initialize all referee system data).
    pub const SELF_CHECKING: u8 = 1;

    /// running stage (free control for robot, enable referee system)
    pub const RUNNING: u8 = 2;

    /// game over stage (unable to control robot, disable referee system)
    pub const GAME_OVER: u8 = 3;

    /// game result
    pub const DRAW: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const RED_WIN: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const BLUE_WIN: u8 = 2;

}


impl Default for GameStatus {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::GameStatus::default())
  }
}

impl rosidl_runtime_rs::Message for GameStatus {
  type RmwMsg = super::msg::rmw::GameStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        status: msg.status,
        total_time: msg.total_time,
        current_time: msg.current_time,
        result: msg.result,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      status: msg.status,
      total_time: msg.total_time,
      current_time: msg.current_time,
      result: msg.result,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      status: msg.status,
      total_time: msg.total_time,
      current_time: msg.current_time,
      result: msg.result,
    }
  }
}


// Corresponds to rmoss_interfaces__msg__RobotStatus
/// msg for robot status in referee system

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub id: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub level: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub name: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub remain_hp: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub max_hp: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub total_projectiles: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub used_projectiles: i32,

    /// only for referee system
    pub hit_projectiles: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub gt_tf: geometry_msgs::msg::Transform,

}



impl Default for RobotStatus {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RobotStatus::default())
  }
}

impl rosidl_runtime_rs::Message for RobotStatus {
  type RmwMsg = super::msg::rmw::RobotStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        id: msg.id,
        level: msg.level,
        name: msg.name.as_str().into(),
        remain_hp: msg.remain_hp,
        max_hp: msg.max_hp,
        total_projectiles: msg.total_projectiles,
        used_projectiles: msg.used_projectiles,
        hit_projectiles: msg.hit_projectiles,
        gt_tf: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Owned(msg.gt_tf)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      id: msg.id,
      level: msg.level,
        name: msg.name.as_str().into(),
      remain_hp: msg.remain_hp,
      max_hp: msg.max_hp,
      total_projectiles: msg.total_projectiles,
      used_projectiles: msg.used_projectiles,
      hit_projectiles: msg.hit_projectiles,
        gt_tf: geometry_msgs::msg::Transform::into_rmw_message(std::borrow::Cow::Borrowed(&msg.gt_tf)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      id: msg.id,
      level: msg.level,
      name: msg.name.to_string(),
      remain_hp: msg.remain_hp,
      max_hp: msg.max_hp,
      total_projectiles: msg.total_projectiles,
      used_projectiles: msg.used_projectiles,
      hit_projectiles: msg.hit_projectiles,
      gt_tf: geometry_msgs::msg::Transform::from_rmw_message(msg.gt_tf),
    }
  }
}


// Corresponds to rmoss_interfaces__msg__RfidStatus

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RfidStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub robot_name: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub supplier_area_is_triggered: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub center_area_is_triggered: bool,

}



impl Default for RfidStatus {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RfidStatus::default())
  }
}

impl rosidl_runtime_rs::Message for RfidStatus {
  type RmwMsg = super::msg::rmw::RfidStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        robot_name: msg.robot_name.as_str().into(),
        supplier_area_is_triggered: msg.supplier_area_is_triggered,
        center_area_is_triggered: msg.center_area_is_triggered,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        robot_name: msg.robot_name.as_str().into(),
      supplier_area_is_triggered: msg.supplier_area_is_triggered,
      center_area_is_triggered: msg.center_area_is_triggered,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      robot_name: msg.robot_name.to_string(),
      supplier_area_is_triggered: msg.supplier_area_is_triggered,
      center_area_is_triggered: msg.center_area_is_triggered,
    }
  }
}


// Corresponds to rmoss_interfaces__msg__RfidStatusArray

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RfidStatusArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub robot_rfid_status: Vec<super::msg::RfidStatus>,

}



impl Default for RfidStatusArray {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RfidStatusArray::default())
  }
}

impl rosidl_runtime_rs::Message for RfidStatusArray {
  type RmwMsg = super::msg::rmw::RfidStatusArray;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        robot_rfid_status: msg.robot_rfid_status
          .into_iter()
          .map(|elem| super::msg::RfidStatus::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        robot_rfid_status: msg.robot_rfid_status
          .iter()
          .map(|elem| super::msg::RfidStatus::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      robot_rfid_status: msg.robot_rfid_status
          .into_iter()
          .map(super::msg::RfidStatus::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to rmoss_interfaces__msg__ExchangeAmmon

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ExchangeAmmon {

    // This member is not documented.
    #[allow(missing_docs)]
    pub robot_name: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub ammo_request: u8,

}



impl Default for ExchangeAmmon {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ExchangeAmmon::default())
  }
}

impl rosidl_runtime_rs::Message for ExchangeAmmon {
  type RmwMsg = super::msg::rmw::ExchangeAmmon;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        robot_name: msg.robot_name.as_str().into(),
        ammo_request: msg.ammo_request,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        robot_name: msg.robot_name.as_str().into(),
      ammo_request: msg.ammo_request,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      robot_name: msg.robot_name.to_string(),
      ammo_request: msg.ammo_request,
    }
  }
}


// Corresponds to rmoss_interfaces__msg__Gimbal
/// msg for Gimbal, pitch and yaw.

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Gimbal {

    // This member is not documented.
    #[allow(missing_docs)]
    pub yaw: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub pitch: f32,

}



impl Default for Gimbal {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::Gimbal::default())
  }
}

impl rosidl_runtime_rs::Message for Gimbal {
  type RmwMsg = super::msg::rmw::Gimbal;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        yaw: msg.yaw,
        pitch: msg.pitch,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      yaw: msg.yaw,
      pitch: msg.pitch,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      yaw: msg.yaw,
      pitch: msg.pitch,
    }
  }
}


// Corresponds to rmoss_interfaces__msg__GimbalCmd
/// cmd msg for controlling gimbal
/// id of task

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GimbalCmd {

    // This member is not documented.
    #[allow(missing_docs)]
    pub tid: u8,

    /// control type
    pub yaw_type: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub pitch_type: u8,

    /// control dada
    pub position: super::msg::Gimbal,


    // This member is not documented.
    #[allow(missing_docs)]
    pub velocity: super::msg::Gimbal,

}

impl GimbalCmd {
    /// constants for control type
    /// position control, set position by absolute angle
    pub const ABSOLUTE_ANGLE: u8 = 1;

    /// position control, set position by relative angle
    pub const RELATIVE_ANGLE: u8 = 2;

    /// velocity control, set velocity
    pub const VELOCITY: u8 = 3;

    /// follow chassis, only used by yaw_type.
    pub const FOLLOW_CHASSIS: u8 = 4;

}


impl Default for GimbalCmd {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::GimbalCmd::default())
  }
}

impl rosidl_runtime_rs::Message for GimbalCmd {
  type RmwMsg = super::msg::rmw::GimbalCmd;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        tid: msg.tid,
        yaw_type: msg.yaw_type,
        pitch_type: msg.pitch_type,
        position: super::msg::Gimbal::into_rmw_message(std::borrow::Cow::Owned(msg.position)).into_owned(),
        velocity: super::msg::Gimbal::into_rmw_message(std::borrow::Cow::Owned(msg.velocity)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      tid: msg.tid,
      yaw_type: msg.yaw_type,
      pitch_type: msg.pitch_type,
        position: super::msg::Gimbal::into_rmw_message(std::borrow::Cow::Borrowed(&msg.position)).into_owned(),
        velocity: super::msg::Gimbal::into_rmw_message(std::borrow::Cow::Borrowed(&msg.velocity)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      tid: msg.tid,
      yaw_type: msg.yaw_type,
      pitch_type: msg.pitch_type,
      position: super::msg::Gimbal::from_rmw_message(msg.position),
      velocity: super::msg::Gimbal::from_rmw_message(msg.velocity),
    }
  }
}


// Corresponds to rmoss_interfaces__msg__ShootCmd
/// cmd msg for shooter
/// id of task

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShootCmd {

    // This member is not documented.
    #[allow(missing_docs)]
    pub tid: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: u8,

    /// control data
    pub projectile_num: u8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub projectile_velocity: f32,

}



impl Default for ShootCmd {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ShootCmd::default())
  }
}

impl rosidl_runtime_rs::Message for ShootCmd {
  type RmwMsg = super::msg::rmw::ShootCmd;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        tid: msg.tid,
        type_: msg.type_,
        projectile_num: msg.projectile_num,
        projectile_velocity: msg.projectile_velocity,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      tid: msg.tid,
      type_: msg.type_,
      projectile_num: msg.projectile_num,
      projectile_velocity: msg.projectile_velocity,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      tid: msg.tid,
      type_: msg.type_,
      projectile_num: msg.projectile_num,
      projectile_velocity: msg.projectile_velocity,
    }
  }
}


// Corresponds to rmoss_interfaces__msg__ChassisCmd
/// cmd msg for controlling chassis
/// id of task

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ChassisCmd {

    // This member is not documented.
    #[allow(missing_docs)]
    pub tid: u8,

    /// control type
    pub type_: u8,

    /// control data
    pub pose: geometry_msgs::msg::Pose,


    // This member is not documented.
    #[allow(missing_docs)]
    pub twist: geometry_msgs::msg::Twist,


    // This member is not documented.
    #[allow(missing_docs)]
    pub accel: geometry_msgs::msg::Accel,

}

impl ChassisCmd {
    /// constants for control type
    /// velocity control, (vx,vy,w) in chassis frame.
    pub const VELOCITY: u8 = 1;

    /// velocity control, follow gimbal's yaw stick automatically,
    /// (vx,vy) in gimbal's yaw frame.
    pub const FOLLOW_GIMBAL: u8 = 2;

    /// velocity control, swing around gimbal's yaw automatically,
    /// (vx,vy) in gimbal's yaw frame.
    pub const SWING: u8 = 3;

    /// velocity control, spin at an angular velocity automatically,
    /// (vx,vy) in gimbal's yaw frame.
    pub const SPIN: u8 = 4;

}


impl Default for ChassisCmd {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ChassisCmd::default())
  }
}

impl rosidl_runtime_rs::Message for ChassisCmd {
  type RmwMsg = super::msg::rmw::ChassisCmd;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        tid: msg.tid,
        type_: msg.type_,
        pose: geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Owned(msg.pose)).into_owned(),
        twist: geometry_msgs::msg::Twist::into_rmw_message(std::borrow::Cow::Owned(msg.twist)).into_owned(),
        accel: geometry_msgs::msg::Accel::into_rmw_message(std::borrow::Cow::Owned(msg.accel)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      tid: msg.tid,
      type_: msg.type_,
        pose: geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Borrowed(&msg.pose)).into_owned(),
        twist: geometry_msgs::msg::Twist::into_rmw_message(std::borrow::Cow::Borrowed(&msg.twist)).into_owned(),
        accel: geometry_msgs::msg::Accel::into_rmw_message(std::borrow::Cow::Borrowed(&msg.accel)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      tid: msg.tid,
      type_: msg.type_,
      pose: geometry_msgs::msg::Pose::from_rmw_message(msg.pose),
      twist: geometry_msgs::msg::Twist::from_rmw_message(msg.twist),
      accel: geometry_msgs::msg::Accel::from_rmw_message(msg.accel),
    }
  }
}


