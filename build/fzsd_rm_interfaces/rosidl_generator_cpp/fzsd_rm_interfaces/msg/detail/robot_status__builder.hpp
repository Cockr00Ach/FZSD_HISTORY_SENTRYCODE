// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from fzsd_rm_interfaces:msg/RobotStatus.idl
// generated code does not contain a copyright notice

#ifndef FZSD_RM_INTERFACES__MSG__DETAIL__ROBOT_STATUS__BUILDER_HPP_
#define FZSD_RM_INTERFACES__MSG__DETAIL__ROBOT_STATUS__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "fzsd_rm_interfaces/msg/detail/robot_status__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace fzsd_rm_interfaces
{

namespace msg
{

namespace builder
{

class Init_RobotStatus_remaining_gold_coin
{
public:
  explicit Init_RobotStatus_remaining_gold_coin(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  ::fzsd_rm_interfaces::msg::RobotStatus remaining_gold_coin(::fzsd_rm_interfaces::msg::RobotStatus::_remaining_gold_coin_type arg)
  {
    msg_.remaining_gold_coin = std::move(arg);
    return std::move(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_projectile_allowance_17mm_1
{
public:
  explicit Init_RobotStatus_projectile_allowance_17mm_1(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_remaining_gold_coin projectile_allowance_17mm_1(::fzsd_rm_interfaces::msg::RobotStatus::_projectile_allowance_17mm_1_type arg)
  {
    msg_.projectile_allowance_17mm_1 = std::move(arg);
    return Init_RobotStatus_remaining_gold_coin(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_hp_deduction_reason
{
public:
  explicit Init_RobotStatus_hp_deduction_reason(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_projectile_allowance_17mm_1 hp_deduction_reason(::fzsd_rm_interfaces::msg::RobotStatus::_hp_deduction_reason_type arg)
  {
    msg_.hp_deduction_reason = std::move(arg);
    return Init_RobotStatus_projectile_allowance_17mm_1(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_armor_id
{
public:
  explicit Init_RobotStatus_armor_id(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_hp_deduction_reason armor_id(::fzsd_rm_interfaces::msg::RobotStatus::_armor_id_type arg)
  {
    msg_.armor_id = std::move(arg);
    return Init_RobotStatus_hp_deduction_reason(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_robot_pos_angle
{
public:
  explicit Init_RobotStatus_robot_pos_angle(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_armor_id robot_pos_angle(::fzsd_rm_interfaces::msg::RobotStatus::_robot_pos_angle_type arg)
  {
    msg_.robot_pos_angle = std::move(arg);
    return Init_RobotStatus_armor_id(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_robot_pos_y
{
public:
  explicit Init_RobotStatus_robot_pos_y(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_robot_pos_angle robot_pos_y(::fzsd_rm_interfaces::msg::RobotStatus::_robot_pos_y_type arg)
  {
    msg_.robot_pos_y = std::move(arg);
    return Init_RobotStatus_robot_pos_angle(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_robot_pos_x
{
public:
  explicit Init_RobotStatus_robot_pos_x(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_robot_pos_y robot_pos_x(::fzsd_rm_interfaces::msg::RobotStatus::_robot_pos_x_type arg)
  {
    msg_.robot_pos_x = std::move(arg);
    return Init_RobotStatus_robot_pos_y(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_shooter_17mm_1_barrel_heat
{
public:
  explicit Init_RobotStatus_shooter_17mm_1_barrel_heat(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_robot_pos_x shooter_17mm_1_barrel_heat(::fzsd_rm_interfaces::msg::RobotStatus::_shooter_17mm_1_barrel_heat_type arg)
  {
    msg_.shooter_17mm_1_barrel_heat = std::move(arg);
    return Init_RobotStatus_robot_pos_x(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_shooter_barrel_heat_limit
{
public:
  explicit Init_RobotStatus_shooter_barrel_heat_limit(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_shooter_17mm_1_barrel_heat shooter_barrel_heat_limit(::fzsd_rm_interfaces::msg::RobotStatus::_shooter_barrel_heat_limit_type arg)
  {
    msg_.shooter_barrel_heat_limit = std::move(arg);
    return Init_RobotStatus_shooter_17mm_1_barrel_heat(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_shooter_barrel_cooling_value
{
public:
  explicit Init_RobotStatus_shooter_barrel_cooling_value(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_shooter_barrel_heat_limit shooter_barrel_cooling_value(::fzsd_rm_interfaces::msg::RobotStatus::_shooter_barrel_cooling_value_type arg)
  {
    msg_.shooter_barrel_cooling_value = std::move(arg);
    return Init_RobotStatus_shooter_barrel_heat_limit(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_maximum_hp
{
public:
  explicit Init_RobotStatus_maximum_hp(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_shooter_barrel_cooling_value maximum_hp(::fzsd_rm_interfaces::msg::RobotStatus::_maximum_hp_type arg)
  {
    msg_.maximum_hp = std::move(arg);
    return Init_RobotStatus_shooter_barrel_cooling_value(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_current_hp
{
public:
  explicit Init_RobotStatus_current_hp(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_maximum_hp current_hp(::fzsd_rm_interfaces::msg::RobotStatus::_current_hp_type arg)
  {
    msg_.current_hp = std::move(arg);
    return Init_RobotStatus_maximum_hp(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_robot_level
{
public:
  explicit Init_RobotStatus_robot_level(::fzsd_rm_interfaces::msg::RobotStatus & msg)
  : msg_(msg)
  {}
  Init_RobotStatus_current_hp robot_level(::fzsd_rm_interfaces::msg::RobotStatus::_robot_level_type arg)
  {
    msg_.robot_level = std::move(arg);
    return Init_RobotStatus_current_hp(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

class Init_RobotStatus_robot_id
{
public:
  Init_RobotStatus_robot_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_RobotStatus_robot_level robot_id(::fzsd_rm_interfaces::msg::RobotStatus::_robot_id_type arg)
  {
    msg_.robot_id = std::move(arg);
    return Init_RobotStatus_robot_level(msg_);
  }

private:
  ::fzsd_rm_interfaces::msg::RobotStatus msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::fzsd_rm_interfaces::msg::RobotStatus>()
{
  return fzsd_rm_interfaces::msg::builder::Init_RobotStatus_robot_id();
}

}  // namespace fzsd_rm_interfaces

#endif  // FZSD_RM_INTERFACES__MSG__DETAIL__ROBOT_STATUS__BUILDER_HPP_
